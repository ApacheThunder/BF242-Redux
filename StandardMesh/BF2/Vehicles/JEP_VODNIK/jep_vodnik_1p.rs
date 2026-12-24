subshader "jep_vodnik_1p_Material0" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular true;
	materialDiffuse 0.588 0.588 0.588;
	materialSpecular 1.0 1.0 1.0;
	materialSpecularPower 25.0;
	transparent true;
	depthwrite false;
	envmap true;
	texture "texture/BF2/Vehicles/mec_vehicleglass_c";
}

subshader "jep_vodnik_1p_Material1" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 0.588 0.588 0.588;
	texture "texture/BF2/Vehicles/Jep_Vodnik/jep_vodnik_c";
}

subshader "jep_vodnik_1p_Material2" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 0.588 0.588 0.588;
	texture "texture/BF2/Vehicles/Jep_Vodnik/jep_vodnik_cockpit_c";
}

subshader "jep_vodnik_1p_Material3" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 0.588 0.588 0.588;
	texture "texture/BF2/Vehicles/Jep_Vodnik/jep_vodnik_c";
}

