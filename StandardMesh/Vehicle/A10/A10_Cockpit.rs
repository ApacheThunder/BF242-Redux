subshader "A10_Cockpit_Material0" "StandardMesh/Default"
{
	lighting true;
	materialDiffuse 1 1 1;
	lightingSpecular false;
	texture "texture/Vehicle/A10/A10_Cockpit";
}
subshader "A10_Cockpit_Material1" "StandardMesh/Default"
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
	texture "texture/Vehicle/A10/A10_PitGlass";
}
subshader "A10_Cockpit_Material2" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular true;
	materialDiffuse 1 1 1;
	materialSpecular 0.12549 0.12549 0.12549;
	materialSpecularPower 20;
	envmap true;
	texture "texture/Vehicle/A10/A10_PitGlass";
}
subshader "A10_Cockpit_Material3" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular true;
	materialDiffuse 1 1 1;
	materialSpecular 0.12549 0.12549 0.12549;
	materialSpecularPower 12.5;
	transparent true;
	twosided true;
	depthWrite false;
	texture "texture/Vehicle/A10/A10_PitGlass";
}





