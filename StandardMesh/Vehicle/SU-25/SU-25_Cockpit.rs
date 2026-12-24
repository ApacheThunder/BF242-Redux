subshader "SU-25_Cockpit_Material0" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular true;
	materialDiffuse 1 1 1;
	materialSpecular 0.12549 0.12549 0.12549;
	materialSpecularPower 12.5;
	transparent true;
	twosided true;
	depthWrite false;
	texture "texture/Vehicle/cp_glass/cp_glass";
}

subshader "SU-25_Cockpit_Material1" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular true;
	materialDiffuse 1 1 1;
	materialSpecular 0.12549 0.12549 0.12549;
	materialSpecularPower 12.5;
	transparent true;
	twosided true;
	depthWrite false;
	envmap true;
	texture ""texture/Vehicle/cp_glass/cp_glass";
}
subshader "SU-25_Cockpit_Material2" "StandardMesh/Default"
{
	lighting true;
	materialDiffuse 1 1 1;
	lightingSpecular false;
	texture "texture/Vehicle/su-25/su-25_cockpit";
}
